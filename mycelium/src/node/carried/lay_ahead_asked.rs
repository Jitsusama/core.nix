//! A pass ahead laid here, as the machine its session runs on asks.
//!
//! A session's scratch is sent ahead of its carry to the machine it
//! will land on, in passes, while the session runs. The parts
//! of a pass lie here until `pi-carry ahead` lays them into a folder
//! of the harness's own beside the scratch, and no session of that
//! id runs here yet. So the node of the machine it runs on asks this
//! one over their link ([`crate::wire::Request::LayAheadAsked`]),
//! and with `drop` asks that a landing no carry will follow be taken
//! away. With `bind` it asks neither: this machine comes to hold
//! the hypha for a pass and runs no program
//! ([`Shared::held_for_a_pass`]).
//!
//! This node honours the ask by four things of its own, each read
//! here and none taken from the asker's word: the asker is proved
//! the end of this node's link with the machine it names; the hypha
//! and the session are named within their bounds, as a folder is
//! named; no session of that id stands here and no start of it is
//! in hand, since one that does has arrived and its scratch is its
//! own; and the hypha is shared here with the machine that asks,
//! or this machine takes that machine's writing of it, as a worker
//! beside it that no ledger names is taken, which is what lets the
//! run into that hypha's scratch ([`Shared::runs_fixed`]). What it
//! gives: a machine has a program run here only in the scratch of a
//! hypha this machine shares with it or takes its writing of, and
//! only ahead of a session.
//!
//! The word runs as the session's own account, in the fence the
//! asking node says the session runs in, never a looser one than
//! this node's own book says of it. One runs for a session at a
//! time: a second ask of the same thing joins the run in hand and
//! starts none, and an ask of another thing waits for that run's
//! end. Nothing bounds how long the run takes, since laying is
//! seconds to minutes: the ask is answered when it ends.
//!
//! What it lays stands here as a second copy of a scratch, so the
//! node keeps each pass in a book of its own ([`super::ahead_kept`])
//! and lays none it couldn't write down there; lays none where one
//! part more would take its disk past the line its keeper holds it
//! under ([`super::ahead_weighed`]); and, once it has answered an
//! ask, takes away each other session's passes that no ask named
//! for a day and no session arrived in
//! ([`super::ahead_unfollowed`]), which no asker waits on.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use serde_json::Value;
use tokio::sync::watch;

use super::super::Shared;
use super::fixed_word::{Ended, OUT_MOST, Unrun, Word};
use crate::carry::PI_CARRY;
use crate::store::Store;
use crate::wire::{LaidAhead, LayAheadAsked, Reply, Response};

/// Where whoever joins a run reads what it answered, once it has.
type Answered = watch::Receiver<Option<Reply>>;

/// The run in hand for each session of each node in this process,
/// by the node's socket and the session: what was asked, and where
/// its answer is read.
static IN_HAND: Mutex<BTreeMap<(PathBuf, String), (LayAheadAsked, Answered)>> =
    Mutex::new(BTreeMap::new());

/// A session's run in hand, held by the ask that began it, which is
/// answered to its end whether or not its asker hears. Dropped
/// before it answered all the same, it is taken out, so an ask that
/// waited on it runs its own.
pub(super) struct Running {
    /// The node and the session it is the run of.
    of: (PathBuf, String),
    /// Where its answer is said.
    answer: watch::Sender<Option<Reply>>,
}

impl Running {
    /// Takes the run out of those in hand and says `reply` to
    /// whoever joined it: out first, so an ask of another thing that
    /// waited finds none in hand.
    pub(super) fn answered(self, reply: &Reply) {
        self.out();
        // Nobody joined it where nobody hears.
        let _ = self.answer.send(Some(reply.clone()));
    }

    /// Takes the run out of those in hand, where it is still the
    /// one there.
    fn out(&self) {
        let mut in_hand = IN_HAND.lock().unwrap_or_else(PoisonError::into_inner);
        let own = self.answer.subscribe();
        if (in_hand.get(&self.of)).is_some_and(|(_, answered)| own.same_channel(answered)) {
            in_hand.remove(&self.of);
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.out();
    }
}

/// The line of `out`, what `pi-carry ahead` wrote, that says what
/// came of it: the first that is a JSON object whose `kind` is one
/// of its three.
fn said(out: &[u8]) -> Option<Value> {
    String::from_utf8_lossy(out)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| {
            matches!(
                line["kind"].as_str(),
                Some("ahead-laid" | "ahead-dropped" | "failed")
            )
        })
}

/// What `here` answers the ask, its `pi-carry` having ended as
/// `ended` says: the pass that stands laid, that the landing was
/// dropped, or why neither, in its program's words cut to what an
/// answer gives, with what it said came of the session's trees; and
/// a refusal where it said nothing an answer can
/// be made of.
fn answer(here: &str, ended: &Ended) -> Reply {
    let said = said(&ended.out);
    let kind = said.as_ref().and_then(|said| said["kind"].as_str());
    let trees = (said.as_ref())
        .and_then(|said| said.get("trees"))
        .filter(|trees| !trees.is_null())
        .map(LaidAhead::handed);
    let laid = match (ended.code, kind, &said) {
        (0, Some("ahead-laid"), Some(said)) => match said["pass"].as_u64() {
            // A pass with no scratch, which its line calls bare, says
            // it isn't whole too, and nothing of the scratch failed in
            // it: it is read first.
            Some(pass) if said["bare"] == true => LaidAhead {
                pass: Some(pass),
                no_scratch: true,
                ..LaidAhead::default()
            },
            // A pass that left a file out is laid as far as it went,
            // and no carry follows it.
            Some(pass) if said["whole"] != false => LaidAhead {
                pass: Some(pass),
                files: said["files"].as_u64(),
                bytes: said["bytes"].as_u64(),
                ..LaidAhead::default()
            },
            Some(pass) => LaidAhead {
                why: Some(format!(
                    "pass {pass} was laid but for files it left out, so it doesn't stand whole"
                )),
                whole_next: true,
                ..LaidAhead::default()
            },
            None => return Err(unsaid(here, ended.code)),
        },
        (0, Some("ahead-dropped"), _) => LaidAhead {
            dropped: true,
            ..LaidAhead::default()
        },
        (1, Some("failed"), Some(said)) => LaidAhead {
            why: Some(LaidAhead::cut(
                said["why"].as_str().unwrap_or("it didn't say why"),
            )),
            whole_next: said["wholeNext"] == true,
            ..LaidAhead::default()
        },
        (code @ (2 | 64), _, _) => {
            return Err(format!(
                "{here}'s {PI_CARRY} refused the ask as put, exiting {code}, so no pass was \
                 laid: send nothing ahead until its {PI_CARRY} is a build that holds this ask"
            ));
        }
        (code, _, _) => return Err(unsaid(here, code)),
    };
    Ok(Response::LaidAhead(LaidAhead { trees, ..laid }))
}

/// What the asker is told where `here`'s `pi-carry` ended with
/// `code` and said nothing an answer can be made of.
fn unsaid(here: &str, code: i32) -> String {
    format!("{here}'s {PI_CARRY} laid no pass and didn't say why, ending {code}: ask again")
}

impl<S: Store> Shared<S> {
    /// Lays now the pass ahead of `asked`'s session whose parts lie
    /// here, or drops its landing, and answers what came of it
    /// ([`Response::LaidAhead`]) once the run ends, or says why
    /// nothing ran.
    ///
    /// It answers only the end of this node's link with the machine
    /// that asks, proved as an asker that relays a start is
    /// ([`Self::relays_as_end_of`]): a session's process can say a
    /// link's words at this socket, and what runs here for another
    /// machine is not its to ask. A client that says no `from` is
    /// refused, as is an ask that names more than its bounds
    /// ([`LayAheadAsked::named_within`]), and one of a session that
    /// stands here or is about to ([`Self::stands_or_starts`]). Each
    /// of those refusals is one fixed line that names nothing the
    /// asker chose, and the log says nothing of a refusal, since
    /// whoever reaches this socket chooses how often it asks; it
    /// says each run it begins, and each ask that waits on one.
    pub(in crate::node) async fn lay_ahead_asked(&self, asked: LayAheadAsked) -> Reply {
        let here = &self.machine;
        let Some(from) = asked.from.clone() else {
            return Err(format!(
                "{here} lays a pass ahead only as the end of its link with the machine a \
                 session runs on asks it: ask it of the node where that session runs"
            ));
        };
        let (_, claims) = self.judged().await.map_err(|why| {
            format!("who asks couldn't be judged, so no pass is laid as asked: {why}; ask again")
        })?;
        if !self.relays_as_end_of(&from, &claims).await {
            return Err(format!(
                "{here} lays a pass ahead only as the end of its link with the machine that \
                 asks, and this asker isn't proved that end: ask it of the node where that \
                 session runs"
            ));
        }
        if !LayAheadAsked::named_within(&asked.quest, &asked.session) {
            return Err(format!(
                "{here} takes no ask to lay a pass ahead that names no hypha or session, or \
                 one past {} bytes or by a word a folder can't be named by: name both, each \
                 a folder's name of {} bytes at most",
                LayAheadAsked::SESSION_MOST,
                LayAheadAsked::SESSION_MOST
            ));
        }
        if self.stands_or_starts(&asked.session, None).is_err() {
            return Err(format!(
                "{here} reads that session as standing here, or a start of it in hand, so it \
                 has arrived and no pass is laid ahead of it: send nothing ahead"
            ));
        }
        if asked.bind && asked.drop {
            return Err(format!(
                "{here} takes no ask that says both to hold a hypha for a pass ahead and to \
                 drop a pass ahead, and reads it as neither: ask for one of them"
            ));
        }
        if asked.bind {
            return self.held_for_a_pass(&from, &asked.quest).await;
        }
        let running = loop {
            match self.in_hand_or_begun(&asked) {
                Ok(running) => break running,
                Err((same, mut answered)) => {
                    said!(
                        "{}'s node asks of its session's landing here while a run for that \
                         session is in hand, so this ask waits on that run's end",
                        from.escape_debug()
                    );
                    // A run let go unanswered says nothing, and this
                    // ask then takes its own turn.
                    let ended = (answered.wait_for(Option::is_some).await.ok())
                        .and_then(|reply| reply.clone());
                    if let Some(reply) = ended.filter(|_| same) {
                        return reply;
                    }
                }
            }
        };
        let reply = self.laid_now(&asked, &from).await;
        running.answered(&reply);
        self.let_go_after(&asked, &from, &reply);
        self.unfollowed_taken_after(&asked, &from);
        reply
    }

    /// Lays the pass `asked` names, or drops its landing, for the
    /// machine `from`, as the run in hand for its session: written
    /// down in this node's book first, a lay weighed against the
    /// disk next, then run, and what came of it written down.
    async fn laid_now(&self, asked: &LayAheadAsked, from: &str) -> Reply {
        let first = self.ahead_named(asked, from)?;
        let weighed = if asked.drop {
            Ok(())
        } else {
            self.weighed_to_lay(asked, from).await
        };
        let (ran, reply) = match weighed {
            Ok(()) => {
                said!(
                    "{}'s node asks that {}",
                    from.escape_debug(),
                    if asked.drop {
                        "its session's landing here be dropped"
                    } else {
                        "a pass ahead of its session be laid here"
                    }
                );
                self.ran_ahead(asked, from).await
            }
            Err(why) => (false, Err(why)),
        };
        self.ahead_came_to(asked, from, (ran, first), &reply);
        reply
    }

    /// The run this ask begins for its session, kept as the one in
    /// hand; or, where one is in hand already, whether it is of the
    /// same thing and where its answer is read.
    pub(super) fn in_hand_or_begun(
        &self,
        asked: &LayAheadAsked,
    ) -> Result<Running, (bool, Answered)> {
        let of = (self.node.clone(), asked.session.clone());
        let mut in_hand = IN_HAND.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((one, answered)) = in_hand.get(&of) {
            return Err((one == asked, answered.clone()));
        }
        let (answer, answered) = watch::channel(None);
        in_hand.insert(of.clone(), (asked.clone(), answered));
        Ok(Running { of, answer })
    }

    /// Runs `pi-carry ahead` for `asked`, of the passes the machine
    /// `from` sent, to its end, and answers whether it ran at all
    /// and what it came to.
    pub(super) async fn ran_ahead(&self, asked: &LayAheadAsked, from: &str) -> (bool, Reply) {
        let here = &self.machine;
        let fence = self.fence_here(&asked.session, asked.fence);
        let mut words: Vec<String> = ["ahead", &asked.quest, "--session", &asked.session]
            .map(str::to_owned)
            .to_vec();
        words.extend(["--from".to_owned(), from.to_owned()]);
        if asked.drop {
            words.push("--dropped".to_owned());
        }
        let word = Word {
            words,
            fence,
            quest: &asked.quest,
            from: Some(from),
            named: ("ahead", &asked.session),
            stdin: None,
            keeps: OUT_MOST,
        };
        // A run that was lost may have laid something before it was.
        let (ran, unrun) = match self.runs_fixed(word).await {
            Ok(ended) => return (true, answer(here, &ended)),
            Err(Unrun::NoFence(why)) => (
                false,
                format!(
                    "{here} lays no pass ahead, having no way to run its {PI_CARRY} in that \
                     session's fence; send nothing ahead: {why}"
                ),
            ),
            Err(Unrun::NoScratch(why)) => (
                false,
                format!(
                    "{here} lays no pass ahead for {from}, whose hypha it doesn't hold as \
                     shared with it; send nothing ahead until it is shared: {why}"
                ),
            ),
            Err(Unrun::Unstarted(why)) => (
                true,
                format!(
                    "{here}'s {PI_CARRY} didn't run, so no pass was laid; ask again once it \
                     does: {why}"
                ),
            ),
        };
        (ran, Err(unrun))
    }
}
