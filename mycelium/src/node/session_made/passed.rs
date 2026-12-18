//! A pick the person makes of a stub's row: an answer to a session
//! this node holds only as a stub ([`super::stubs`]), which lives on
//! a machine no link of this node's reaches. No inbox here is its
//! session's, so the node hands the pick to the node that told the
//! stub, for that one to pass on to the machine the stub names
//! ([`crate::link::starts::Asks::steer_passed`]).
//!
//! Only a pick goes: an answer that gives a choice an ask or a look
//! showed, said as the person's, which this node saw the person's
//! own login make. What they type stays on the machine they type it
//! on, and a pick nobody was seen to make is no pick of theirs: each
//! is refused here in words and goes nowhere, the log saying which
//! process asked a pick that wasn't seen, and never what it gave.
//!
//! A clearing goes as a pick does and no wider: an answer that says
//! `cleared` in place of a choice, which ends its ask with no yes
//! and no no and grants nothing ([`Steer::clears`]). It is held to
//! every term of this file a pick is, and each refusal and line of
//! the log says it by its own word ([`Passed`]).
//!
//! The node that passes a pick on takes it only by a surface this
//! node proved made it. Where this node can prove no surface of any
//! asker ([`Shared::picks_cross`]) no pick made here crosses, so
//! each is refused here, handed to nobody, in words that end on the
//! session's own window; its row says the same before one is made
//! ([`super::Shown`]).
//!
//! A pick that can go nowhere now is not refused but owed
//! ([`Unsteered::handed_nowhere`]), so whoever made it keeps it and
//! makes it again as it stands: where the stub says its session's
//! machine is out of reach, where no link reaches the node that told
//! it, where that node is from before it passed a steer on, and
//! where that node says the machine is out of its own reach
//! ([`crate::wire::passed::PASSED_NOWHERE`]). Whatever else that
//! node answers is said as it came.

use serde_json::Value;

use super::super::unsteered::Unsteered;
use super::super::{Shared, sessions_going_by};
use super::stubs;
use crate::link::starts::Asks;
use crate::record::{Session, State};
use crate::steer::{self, Passed, Steer};
use crate::store::Store;
use crate::wire::{Response, passed};
use crate::words;

/// What `steer`, said to a stub's row of a session living on the
/// machine `on`, is that goes on for the person, a pick or a
/// clearing of theirs, or why it goes nowhere where it is neither:
/// nothing but a choice shown, or that its ask is cleared, is
/// passed on for them.
fn passed_as(steer: &Steer, said: &Value, on: &str) -> Result<Passed, String> {
    let address = &steer.address;
    let passes = steer.passes().filter(|_| steer::claims_the_person(said));
    passes.ok_or_else(|| {
        format!(
            "{address} lives on {on}, which this machine reaches through another's node \
             alone, and only the shown choices can be picked from here: say this on {on}"
        )
    })
}

/// Why `what`, made on the machine `here` for the session going by
/// `address` on the machine `on`, is handed to nobody where the
/// node of `here` can prove no surface: the node that would pass
/// it on takes it only by one.
fn crosses_none(what: Passed, here: &str, address: &str, on: &str) -> String {
    format!(
        "{here}'s node can prove no surface of the person's, so it passes no {} on to \
         {address} on {on}: open that session's window and answer in it",
        what.named()
    )
}

impl<S: Store> Shared<S> {
    /// Steers as [`Self::steer_seen`] does, once who asks is judged
    /// ([`Self::may_say`]), but a steer for a session this node
    /// holds only as a stub: that one is passed on through the
    /// node that told the stub ([`Self::passed`]), where it is a
    /// pick this node saw the person's own login make and a pick
    /// made here can cross at all. One meant for a machine alone
    /// (`only`) is none of these.
    pub(in crate::node) async fn steer_judged(
        &self,
        address: &str,
        said: &Value,
        only: Option<&str>,
        asked: Option<String>,
    ) -> Result<Response, Unsteered> {
        let stub = self.told_as_a_stub(address).filter(|_| only.is_none());
        let seen = self.may_say(said).await;
        let Some((teller, row)) = stub else {
            return self.steer_seen(address, said, only, seen?, asked).await;
        };
        let mut steer = Steer::new(address, said)?;
        let what = passed_as(&steer, said, &row.machine)?;
        let (on, named) = (row.machine.as_str(), what.named());
        let unseen = format!(
            "this machine's node didn't see the person's own login make this {named} for \
             {}, so it is passed on to nobody: make it again here, or on {on}",
            steer.address
        );
        let Ok(true) = seen else {
            let process = self
                .client
                .map_or_else(|| "no process".to_owned(), |pid| pid.to_string());
            said!(
                "a {named} for {} on {on} is passed on to nobody: process {process}, which \
                 asked it, wasn't seen to be the person's own login",
                steer.address
            );
            return Err(seen.err().unwrap_or(unseen).into());
        };
        if !self.picks_cross() {
            return Err(crosses_none(what, &self.machine, &steer.address, on).into());
        }
        steer.seen(said, true)?;
        self.passed((steer, what), (&teller, &row), asked).await
    }

    /// The row that goes by `address` of a stub the last judgement
    /// read, with the machine whose node told it, where the node
    /// judges no session that goes by the address or is the row's.
    fn told_as_a_stub(&self, address: &str) -> Option<(String, Session)> {
        let judged = self.lock().state.sessions();
        if !sessions_going_by(&judged, address).is_empty() {
            return None;
        }
        let told = stubs::told(&self.judgements.last(), &self.machine, address);
        told.filter(|(_, row)| judged.iter().all(|one| one.id != row.id))
    }

    /// Hands `steer`, a pick or a clearing as `what` says, which
    /// this node saw the person's own login
    /// make for the session `row` lists, to `teller`, the machine
    /// whose node told its stub, to pass on to the machine the row
    /// names, and answers as that node does. One that can go
    /// nowhere now is owed, as this file's head says each. It
    /// bears the surface the node proved `asked` it, where it
    /// proved one.
    async fn passed(
        &self,
        (mut steer, what): (Steer, Passed),
        (teller, row): (&str, &Session),
        asked: Option<String>,
    ) -> Result<Response, Unsteered> {
        let (on, address) = (row.machine.as_str(), steer.address.clone());
        if row.state == State::Unreachable {
            let why = format!("{on} is out of reach, so {address} can't be told now");
            return Err(Unsteered::handed_nowhere(why));
        }
        if steer.talk().is_none() {
            steer.body.insert("id".to_owned(), words::talk_id().into());
        }
        let talk = steer.talk();
        let unopened = talk.and_then(|talk| steer::open_talk(&self.steers, &address, talk).err());
        let afar = steer.afar_as(asked.as_deref());
        match self.asks.steer_passed(teller, afar, on).await? {
            Ok(steered @ Response::Steered { .. }) => {
                self.keep_told(&steer, on, unopened, true);
                Ok(steered)
            }
            Ok(other) => Err(Unsteered::from(format!(
                "{teller} answered {other:?}, not that the {} was passed on",
                what.named()
            ))),
            Err(why) => Err(match passed::passed_nowhere(&why) {
                Some(reach) => Unsteered::handed_nowhere(reach.to_owned()),
                None if Asks::too_old_to_pass(&why) => Unsteered::handed_nowhere(why),
                None => why.into(),
            }),
        }
    }
}
