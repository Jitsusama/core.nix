//! A session's fence lowered as the node's socket is asked for it
//! ([`crate::wire::LowerFence`]).
//!
//! A lowering is never the session's own act. Whoever asks it
//! vouches for what that session read and wrote while fenced, so the
//! node takes it only from the person's own login or an agent its
//! second reading shows unfenced ([`Shared::unfenced_asking`]), at
//! its own socket, and keeps who asked, when and why. It lowers only
//! a session that stands nowhere here, so no process of it runs on
//! under a judgement that changed beneath it: one that runs, is
//! parked, is held or is coming back is refused, in words that say
//! what to do first. It lowers only the agent fence, and never one a
//! hypha's own needs asked for, which somebody wrote down
//! ([`crate::node::starts::Starts::fence_written_of`]): one a spawn
//! named is lowered, since a harness says so of its default too.
//!
//! What says a session's fence is what was seen
//! ([`super::Seen`]) and the lines kept of its holds
//! ([`crate::node::comes_back`]), and what is left to lower is
//! judged from those two alone, each time it is asked: the lowering
//! is kept, then what was seen is lowered, then the lines, so a node
//! stopped between any two is asked again and finishes, and answers
//! that the session stands in no fence only once neither says one.

use std::collections::HashSet;

use jiff::Timestamp;

use super::super::{NOT_REOPENED, Seen as Standing, Shared, ended};
use super::lowered::Unlowered;
use crate::bulk::refusals::short;
use crate::declared::Kind;
use crate::placement::FenceFrom;
use crate::record::Session;
use crate::record::letters::shown;
use crate::store::Store;
use crate::wire::{By, FenceLowered, LowerFence, LoweredBy, Lowering, Reply, Response};

/// The most letters a refusal shows of an error's own words.
const WHY_SHOWN: usize = 60;

/// The most letters a refusal shows of a session's id, which its
/// asker chose; a session's id is 36.
const ID_SHOWN: usize = 40;

/// The way that works, which a refusal of an asker ends on.
const WAY: &str = "ask from a session begun outside every fence";

/// Who asks a lowering: how they were judged, and the address and
/// the id of the session that asked, where an agent did.
type Asker = (LoweredBy, Option<String>, Option<String>);

impl<S: Store> Shared<S> {
    /// Lowers the fence of the session `asked` names from the agent
    /// fence to none, as this file opens by saying, and answers the
    /// lowering kept; or answers the newest one kept of a session
    /// that says no fence, none of one never lowered. Refused,
    /// nothing changed, in words that open with this machine's name
    /// and end on what works.
    pub(in crate::node) async fn lower_fence_asked(&self, asked: LowerFence) -> Reply {
        let machine = &self.machine;
        if !asked.bounded() {
            return Err(format!(
                "{machine} lowers no fence: the ask names a session by its id, 1 to {} bytes, \
                 and says why in one line of 1 to {} bytes; say both so and ask again",
                LowerFence::SESSION_MOST,
                LowerFence::WHY_MOST
            ));
        }
        let vouching =
            (self.lowers().await).map_err(|why| format!("{machine} lowers no fence: {why}"))?;
        let lowered = self.lowered_for(&asked, vouching)?;
        Ok(Response::FenceLowered(Box::new(FenceLowered {
            session: asked.session,
            lowered,
        })))
    }

    /// Who asks a lowering here, where the asker may: the person's
    /// own login, or an agent the judge names short of strictly
    /// fenced that the second reading shows unfenced and a session
    /// claims, since a lowering names who vouched. Else why not,
    /// ending on the way that works.
    async fn lowers(&self) -> Result<Asker, String> {
        let (by, _) = self.judged().await.map_err(|why| {
            let why = shown(&why, WHY_SHOWN);
            format!("who asks it couldn't be told ({why}); {WAY}")
        })?;
        match by {
            By::Person => Ok((LoweredBy::Person, None, None)),
            By::Agent(Kind::Strict) => Err(format!(
                "a strictly fenced session asks it, and only the person's own login or a \
                 session that runs in no fence lowers one; {WAY}"
            )),
            By::Agent(_) => match self.unfenced_asking(by, None).await {
                Some(claiming) => {
                    let Some((session, _)) = claiming.into_iter().next() else {
                        return Err(format!(
                            "its asker is no session's process, so nobody would vouch for \
                             the lowering; {WAY}"
                        ));
                    };
                    let known = self.lock().state.sessions();
                    let address = self.known_address(&known, &session).map(str::to_owned);
                    Ok((LoweredBy::Agent, address, Some(session)))
                }
                None => Err(format!(
                    "its asker isn't proved to run in no fence, by the sessions that claim \
                     its process and by the kernel; {WAY}, or at the person's own login"
                )),
            },
        }
    }

    /// Refuses where the session `session` stands on this machine
    /// still, as a start of it would be refused: it is live, parked
    /// where its holder wakes it, held, carried away or waiting for
    /// its turn.
    fn stands_nowhere(&self, session: &str) -> Result<(), String> {
        let (machine, id) = (&self.machine, short(session, ID_SHOWN));
        let away = self.carried_away().map_err(|why| {
            if self.unreadable.first(&why) {
                said!("{why}");
            }
            format!(
                "{machine} lowers no fence of {id}, since which sessions it carried away \
                 couldn't be read; ask again"
            )
        })?;
        let (known, coming_back) = {
            let inner = self.lock();
            let known = inner.state.sessions();
            (known, ended::coming_back(away, inner.turns.waiting()))
        };
        let judged: Vec<Session> = (known.iter().filter(|one| one.id == session))
            .cloned()
            .collect();
        let looked = self.looked(&judged);
        let standing = Standing {
            held: looked.held(&self.held),
            coming_back: &coming_back,
            ended: HashSet::new(),
            looked: &looked,
        };
        (self.unclaimed_as_named(session, &id, &known, &standing)).map_err(|stands| {
            let stands = stands.strip_suffix(NOT_REOPENED).unwrap_or(&stands);
            format!(
                "{machine} lowers no fence: {stands}; end it, then lower its fence, then \
                 start it again"
            )
        })
    }

    /// Refuses where a start that began a hold of `session` here
    /// declared its fence from a hypha's needs, or from a source
    /// this build doesn't know: `id` is the session as a refusal
    /// shows it.
    fn unwritten(&self, session: &str, id: &str) -> Result<(), String> {
        let machine = &self.machine;
        match self.starts.fence_written_of(machine, session) {
            None => Ok(()),
            Some(FenceFrom::Quest) => Err(format!(
                "{machine} lowers no fence of {id}: its hypha's needs ask for that fence; take \
                 it off the hypha's needs, then begin a new session"
            )),
            Some(_) => Err(format!(
                "{machine} lowers no fence of {id}: a start declared its fence from a source \
                 this node doesn't know; begin a new session for its work"
            )),
        }
    }

    /// What the ask `asked` comes to, `vouching` being who asks it:
    /// the lowering made and kept, the newest one kept where nothing
    /// says a fence, or the refusal.
    fn lowered_for(&self, asked: &LowerFence, vouching: Asker) -> Result<Option<Lowering>, String> {
        let (machine, session) = (&self.machine, asked.session.as_str());
        let id = short(session, ID_SHOWN);
        self.stands_nowhere(session)?;
        let untold = |why: &str| {
            format!(
                "{machine} lowers no fence, since what it saw of its sessions' fences \
                 couldn't be read: {}; ask again",
                shown(why, WHY_SHOWN)
            )
        };
        let unkept = |what: &str, why: &str| {
            let why = shown(why, WHY_SHOWN);
            format!("{machine} lowers no fence of {id}, since {what}: {why}; ask again")
        };
        let strict = || {
            format!(
                "{machine} lowers no fence of {id}: it ran strictly fenced, and only the \
                 agent fence is lowered; begin a new session for its work"
            )
        };
        let seen = self.fences.strictest(session).map_err(|why| untold(&why))?;
        let lines = (self.lines_fence(session)).map_err(|error| {
            unkept(
                "the lines kept of its holds couldn't be read",
                &error.to_string(),
            )
        })?;
        match seen.max(lines) {
            Kind::Strict => return Err(strict()),
            Kind::None => return Ok(self.fences.lowered(session)),
            Kind::Fence => {}
        }
        self.unwritten(session, &id)?;
        let (by, address, asker_session) = vouching;
        let lowering = Lowering {
            was: Kind::Fence,
            at: Timestamp::now(),
            by,
            asker: address,
            asker_session,
            why: asked.why.clone(),
        };
        (self.fences.lower(session, &lowering)).map_err(|why| match why {
            Unlowered::Strict => strict(),
            Unlowered::Untold(why) => untold(&why),
            Unlowered::Unkept(why) => unkept("the lowering couldn't be kept", &why),
        })?;
        (self.lines_lowered(session)).map_err(|error| {
            unkept(
                "a line kept of its holds couldn't be lowered",
                &error.to_string(),
            )
        })?;
        let who = match (&lowering.asker, &lowering.asker_session) {
            (Some(address), _) => format!("the session {address}"),
            (None, Some(asked)) => format!("the session {asked}"),
            (None, None) => "the person's own login".to_owned(),
        };
        said!(
            "mycelium: the fence of the session {session} is lowered from the agent fence to \
             none, asked by {who}: {}",
            lowering.why
        );
        Ok(Some(lowering))
    }
}
