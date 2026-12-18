//! A pass ahead of a session that runs here, taken to the machine it
//! will land on by this node itself.
//!
//! The five steps of a pass are [`crate::ahead`]'s, and this is the
//! road they are taken over on a node: the session's harness is run
//! as the session's own account in its fence
//! ([`Shared::runs_fixed`]), the bind, the send of the parts and the
//! landing's lay are this node's own acts, asked in its own process
//! and judged as no client's, and the file that names a pass is read
//! where the bulk road reads it. One function takes a pass
//! ([`Shared::takes_ahead`]), for a client that asks one at the
//! socket ([`Shared::send_ahead_for_asker`]).
//!
//! One pass of a session is taken at a time, and what the node
//! keeps of the pass that stood before is forgotten as the next
//! begins ([`StandsAhead::begins`]): a landing that lays a pass
//! holds its folder at neither. A pass that stands whole at its end
//! is kept for the session's next order
//! ([`super::stands_ahead`]), on the thread that took it. An asker
//! that hangs up ends nothing: its pass goes on to its end and is
//! kept as any is, so the bytes it sent serve the order that
//! follows.
//!
//! Three things end the wait for a pass's parts: each lying at the
//! landing, their standing still for [`QUIET`], and this node
//! stopping. Each look sleeps on the pass's own thread, which is
//! none of the node's.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::super::Shared;
use super::super::weighed::Owing;
use super::fixed_word::{OUT_MOST, Unrun, Word};
use super::stands_ahead::StandsAhead;
use crate::ahead::quiet::Quiet;
use crate::ahead::{self, Asked, Laid, Named, Outcome, Packed, Road, Unpacked, refusals};
use crate::bulk::ground::Folder;
use crate::carry::through::short_host;
use crate::declared::Kind;
use crate::store::Store;
use crate::wire::{BulkAsked, BulkPart, LayAhead, Reply, Request, Response, SendAhead, SentAhead};

/// For how long the parts of a pass may stand still on their way
/// before the pass is given up.
const QUIET: Duration = Duration::from_secs(SendAhead::QUIET_SECONDS);

/// This node's road for one pass.
struct Taking<S: Store> {
    /// The node that takes it.
    node: Shared<S>,
    /// Where the node's own acts are awaited from the pass's thread.
    runtime: tokio::runtime::Handle,
    /// The fence the session runs in, as this node reads it.
    fence: Kind,
    /// How its looks are paced.
    quiet: Quiet,
    /// Set once the node has stopped.
    stopped: Arc<AtomicBool>,
}

impl<S: Store> Taking<S> {
    /// Runs `pi-carry ahead` for `of` with `more` after its names,
    /// as the session's account in its fence, and says the code it
    /// ended with and what it wrote.
    ///
    /// # Errors
    ///
    /// Why it ran nothing, in the node's words.
    fn harness(&self, of: &Asked, more: &[&str]) -> Result<(i32, Vec<u8>), String> {
        let named = ["ahead", &of.quest, "--session", &of.session, "--to", &of.to];
        let words = named.iter().chain(more).map(|&word| word.to_owned());
        let word = Word {
            words: words.collect(),
            fence: self.fence,
            quest: &of.quest,
            // The session stands here, as whoever began this pass
            // read, so its hypha counts as one asked here.
            from: None,
            named: ("ahead", &of.session),
            stdin: None,
            keeps: OUT_MOST,
        };
        match self.runtime.block_on(self.node.runs_fixed(word)) {
            Ok(ended) => Ok((ended.code, ended.out)),
            Err(Unrun::NoFence(why) | Unrun::NoScratch(why) | Unrun::Unstarted(why)) => Err(why),
        }
    }

    /// What the node answers the bulk ask `ask` makes of pass `pass`.
    ///
    /// # Errors
    ///
    /// The node's refusal, in its words, or what it answered where
    /// that is no answer to a bulk ask.
    fn bulk(
        &self,
        ask: fn(BulkAsked) -> Request,
        of: &Asked,
        pass: u64,
    ) -> Result<Vec<BulkPart>, String> {
        let asked = BulkAsked {
            quest: of.quest.clone(),
            session: of.session.clone(),
            to: of.to.clone(),
            pass: Some(pass),
        };
        match self.runtime.block_on(self.node.bulk_asked(ask(asked)))? {
            Response::BulkFared(fared) => Ok(fared.parts),
            _ => Err(refusals::broke_off(&self.node.machine, of)),
        }
    }
}

impl<S: Store> Road for Taking<S> {
    fn here(&self) -> &str {
        &self.node.machine
    }

    fn pack(&mut self, of: &Asked, whole: bool) -> Result<Packed, Unpacked> {
        let more: &[&str] = if whole { &["--whole"] } else { &[] };
        match self.harness(of, more) {
            Ok((code, out)) => ahead::packed(Some(code), &out),
            Err(why) => Err(Unpacked::of(why)),
        }
    }

    fn bind(&mut self, of: &Asked) -> Result<(), String> {
        self.runtime.block_on(self.node.bind_ahead_as_node(of))
    }

    fn named(&mut self, of: &Asked, pass: u64) -> Result<Vec<Named>, String> {
        let here = short_host(&self.node.machine);
        let scratch = self.node.keeps().ok().and_then(|keeps| keeps.shares);
        scratch
            .and_then(|shares| Folder::at(&shares.scratch).ok())
            .and_then(|scratch| scratch.within(&of.quest).ok())
            .and_then(|quest| crate::bulk::ahead::parts_of(&quest, here, &of.session, pass))
            .ok_or_else(|| refusals::unnamed(&self.node.machine, of, pass))
    }

    fn send(&mut self, of: &Asked, pass: u64) -> Result<Vec<BulkPart>, String> {
        self.bulk(Request::BulkSend, of, pass)
    }

    fn fared(&mut self, of: &Asked, pass: u64) -> Result<Vec<BulkPart>, String> {
        self.bulk(Request::BulkFared, of, pass)
    }

    fn wait(&mut self, moved: bool) -> bool {
        if self.stopped.load(Ordering::Relaxed) {
            return false;
        }
        self.quiet.sleeps(moved).is_some_and(|slept| {
            std::thread::sleep(slept);
            true
        })
    }

    fn lay(&mut self, of: &Asked) -> Result<Laid, String> {
        let asked = LayAhead {
            quest: of.quest.clone(),
            session: of.session.clone(),
            to: of.to.clone(),
            drop: false,
        };
        match self.runtime.block_on(self.node.lay_ahead_as_node(asked))? {
            Response::LaidAhead(laid) => Ok(Laid {
                pass: laid.pass,
                whole_next: laid.whole_next,
                why: laid.why,
                no_scratch: laid.no_scratch,
            }),
            _ => Err(refusals::broke_off(&self.node.machine, of)),
        }
    }

    fn keep(&mut self, of: &Asked, pass: u64) -> Result<(), String> {
        let (code, out) = self.harness(of, &["--landed", &pass.to_string()])?;
        ahead::kept(Some(code), &out, pass)
    }
}

impl<S: Store> Shared<S> {
    /// Takes one pass of `of`'s scratch ahead to its end, for a
    /// session that stands here as whoever calls this read, and says
    /// what came of it; where a pass stands whole there, having kept
    /// it for the session's next order. Nothing here is taken under
    /// the lock carries are made under, and a second pass of a
    /// session whose pass is in hand is failed with nothing asked.
    pub(in crate::node) async fn takes_ahead(&self, of: Asked) -> Outcome {
        let Some(in_hand) = StandsAhead::begins(&self.run.ahead, &of.session) else {
            return Outcome::Failed(refusals::in_hand(&self.machine, &of));
        };
        let mut road = Taking {
            node: self.clone(),
            runtime: tokio::runtime::Handle::current(),
            fence: self.fence_here(&of.session, self.arrives_in(&of.session, true)),
            quiet: Quiet::of(QUIET),
            stopped: self.stopped.flag(),
        };
        let asked = of.clone();
        // The pass in hand goes with the thread that takes it, so
        // an asker that lets go of this frees no other to begin.
        let taken = tokio::task::spawn_blocking(move || {
            let outcome = ahead::pass(&mut road, &asked);
            if let Outcome::Stands(pass) = outcome {
                in_hand.keep(&asked.to, pass);
            }
            outcome
        });
        taken
            .await
            .unwrap_or_else(|_| Outcome::Failed(refusals::broke_off(&self.machine, &of)))
    }

    /// Holds the pass a session asks of its own scratch to what its
    /// own carry is held to at this socket: the hypha is the one
    /// this node reads the session as extending
    /// ([`Self::own_carrys_quest`]), and, on a machine that keeps a
    /// machine as having made it, a worker machine beside is sent it
    /// only on that machine's word
    /// that it was given the hypha, or on this machine's own of a
    /// hypha shown to be its realm's, counted among those it sent
    /// there on its word ([`Self::own_socket_judged`]). So a
    /// session sends no scratch but its own ahead, and to no
    /// machine it couldn't carry itself to.
    ///
    /// # Errors
    ///
    /// Where the session stands here by no one address, in that
    /// carry's words; where it extends another hypha; and why
    /// that carry isn't made, in its words.
    pub(in crate::node) fn held_as_its_carry(&self, of: &Asked) -> Result<(), String> {
        let sessions = self.lock().state.sessions();
        let address = self.address_of(&sessions, &of.session).to_ascii_uppercase();
        let target = self.alone_here(&sessions, &address)?;
        let (places, quest, _) = self.own_carrys_quest(target, &address)?;
        if quest != of.quest {
            return Err(format!(
                "{} reads {address} as extending another hypha than the one named, so it \
                 takes no pass ahead of that scratch; name the hypha that session extends",
                self.machine
            ));
        }
        let held = (address.as_str(), of.session.as_str());
        self.own_socket_judged(&places, (&of.to, &quest), held, &mut Owing::default())
    }

    /// Answers a pass ahead asked sent at this node's socket
    /// ([`SendAhead`]): takes it and says what stands at the machine
    /// asked of ([`SentAhead`]). Who may ask is who may ask a pass
    /// laid ([`Self::asks_for_any`]): the person's or the node's own
    /// process for any session that stands here, and a session for
    /// itself alone, held to what its own carry is
    /// ([`Self::held_as_its_carry`]).
    ///
    /// # Errors
    ///
    /// In one line that opens with this machine: where the ask
    /// names its hypha, session or machine by no plain name, or
    /// names this machine; where the asker is none of those; where
    /// the session doesn't stand here; and where a pass was due and
    /// didn't come to stand, in the words it failed in.
    pub(in crate::node) async fn send_ahead_for_asker(&self, asked: SendAhead) -> Reply {
        let here = &self.machine;
        if !asked.bounded() {
            return Err(format!(
                "{here} takes no pass ahead of a hypha, session or machine named by no plain \
                 name or one past its bound; name the hypha, its session and the machine it \
                 will land on"
            ));
        }
        let of = Asked {
            quest: asked.quest,
            session: asked.session,
            to: asked.to,
        };
        if of.to == *here {
            return Err(format!(
                "{here} is the machine that session runs on, so it takes no pass ahead to \
                 itself; name the machine the session will land on"
            ));
        }
        if !self.asks_for_any().await {
            let asking = self.asking_session().await;
            if asking.as_deref() != Ok(of.session.as_str()) {
                return Err(format!(
                    "{here} takes a pass ahead for the person, its node's own programs, or \
                     the session whose scratch it is, and this asker is none of them; ask \
                     as the session whose scratch goes ahead"
                ));
            }
            self.held_as_its_carry(&of)?;
        }
        if self.runs_on().get(&of.session) != Some(here) {
            return Err(format!(
                "{here} doesn't hold that session as standing here, so it takes no pass \
                 ahead of it; ask the node of the machine where that session runs"
            ));
        }
        match self.takes_ahead(of).await {
            Outcome::Stands(pass) => Ok(Response::SentAhead(SentAhead::stands(pass))),
            Outcome::Not(why) => Ok(Response::SentAhead(SentAhead::none(&why))),
            Outcome::Failed(why) => Err(why),
        }
    }
}
