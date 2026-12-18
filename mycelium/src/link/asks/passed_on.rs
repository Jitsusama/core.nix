//! A steer for a session that lives on another machine than the
//! one its link reaches, which the node at the link's far end is to
//! pass on: a pick the person makes where a stub that node told
//! shows them the session. Its frame names the machine the session
//! lives on. Only a pick goes this way, or a clearing, an answer
//! that says its ask is cleared and gives nothing, which is held
//! to all a pick is here and said by its own word ([`Passed`]);
//! and what the end that
//! hears one does: it writes none of it into an inbox of its own
//! machine, refuses one for a session it told no stub of from that
//! machine, and hands any other to its machine's node
//! ([`SteerPassed`]), which alone vouches it and sends it on, and
//! whose answer the end says back as it came.
//!
//! The end says three things of the pick that only it knows: the
//! machine at its far end, whether that end said its node saw the
//! person's own login make the pick, and whether this node dialled
//! that machine itself by a line of its SSH file that names it
//! ([`crate::link::dialled::Dialled::holds_to_a_key_named`]), the
//! one dial a node vouches a pick over.
//! It judges none of them: its node does, having proved the asker
//! this link's end by no word of the end's.

use std::io;
use std::path::Path;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;

use crate::link::{End, cut, stubs};
use crate::steer::{self, Passed, Steer};
use crate::store::Store;
use crate::wire::marked::Said;
use crate::wire::passed::{PASSED_NOWHERE, SteerPassed};
use crate::wire::{Reply, Request, Sprout};

/// The most characters a refusal of this file's runs to, why it
/// failed cut to what its way leaves of them.
const REFUSAL_MOST: usize = 240;

/// `refusal`, which ends on its way, then `opens` and as much of
/// `why` as [`REFUSAL_MOST`] characters leave over.
fn with_why(refusal: String, opens: &str, why: &io::Error) -> String {
    let left = REFUSAL_MOST.saturating_sub(refusal.chars().count() + opens.len());
    let why: String = why.to_string().chars().take(left).collect();
    refusal + opens + &why
}

/// Asks the node on `node` to pass on the pick `passed` names,
/// or the clearing, as `what` says which,
/// and answers as it does: its own words where it refused, which
/// say where the person answers instead. A node that wasn't
/// reached, or was written less than the ask's whole line, read
/// no ask, so the pick was written nowhere: that is no refusal of
/// the person's answer, and is said in words that open
/// [`PASSED_NOWHERE`], for the machine it was made on to keep it
/// and hand it again. One that was asked and gave no answer that
/// reads may have told its session all the same, so that one is
/// refused, saying so. However long the
/// machine the pick is for takes to answer, the node is waited on:
/// it bounds its own asking, and the link's loop hears on
/// meanwhile.
async fn passed_by(node: &Path, passed: SteerPassed, what: Passed, here: &str) -> Reply {
    let (address, on) = (cut(&passed.address), cut(&passed.on));
    let (named, making) = (what.named(), what.making());
    let unreached = |error: io::Error| {
        let nowhere =
            format!("{PASSED_NOWHERE}{here}'s node wasn't reached, so {address} can't be told now");
        with_why(nowhere, ". It failed: ", &error)
    };
    let unanswered = |error: io::Error| {
        let refusal = format!(
            "{here}'s node gave no answer that reads of this {named}, so {address} may have \
             been told: look at its row before {making} again, or answer on {on}"
        );
        with_why(refusal, ". It said: ", &error)
    };
    let stream = UnixStream::connect(node).await.map_err(unreached)?;
    let (reading, mut writing) = stream.into_split();
    let ask = Request::SteerPassed(Said(Ok(passed)));
    let mut ask = serde_json::to_vec(&ask).map_err(|error| unreached(error.into()))?;
    ask.push(b'\n');
    writing.write_all(&ask).await.map_err(unreached)?;
    let mut lines = BufReader::new(reading).lines();
    let line = lines.next_line().await.map_err(unanswered)?;
    let silent = || unanswered(io::ErrorKind::UnexpectedEof.into());
    let answered = serde_json::from_str::<Reply>(&line.ok_or_else(silent)?);
    answered.map_err(|error| unanswered(error.into()))?
}

/// What `steer`, said for a session living on the machine `on`, is
/// that a node passes on for another ([`Steer::passes`]), or why it
/// is passed on by nobody, as the end of the machine `here` says
/// it, where it is neither: what the person types
/// stays on the machine they typed it on, and a node passes on for
/// another only a choice they picked of those shown, or that they
/// cleared an ask.
fn passed_as(here: &str, steer: &Steer, on: &str) -> Result<Passed, String> {
    let (address, on) = (cut(&steer.address), cut(on));
    steer.passes().ok_or_else(|| {
        format!(
            "{here} passes on only a pick of a shown choice or a clearing of an ask, and \
             this steer for {address} on {on} is neither: say it on that machine"
        )
    })
}

/// Why `steer` stays on the machine `here`, where it does: one its
/// node laid a machine on, for the other end to pass it on to
/// ([`Steer::passes_to`]), crosses only where it is a pick or a
/// clearing. Every other steer is none of this file's to hold.
pub(in crate::link) fn stays_because(steer: &Steer, here: &str) -> Option<String> {
    passed_as(here, steer, steer.passes_to()?).err()
}

impl<S: Store> End<S> {
    /// Hands `steer`, which the other end said as `said` for a
    /// session living on the machine `on`, to this machine's node
    /// to pass on, the answer to the ask `ask` written by the
    /// link's loop once the node gives it; or says why this end
    /// hands it to nobody. Nothing of such a steer is written
    /// here, since its session has no inbox on this machine. One
    /// that is no pick and no clearing is refused as such
    /// ([`passed_as`]), and so is one for a session this end told the other no stub of from
    /// that machine ([`Self::told_living_on`]): the machine is
    /// that end's word, and an end reaches through this one only
    /// to a session this one showed it. A word in any other shape
    /// than a name is the name of no machine this end told a stub
    /// from, and is said back as it was written. An end with no
    /// socket of its node passes none on either. `seen` is whether
    /// the other end said its node checked who asked, and the
    /// surface it said asked, which goes on only as
    /// [`End::steered`] would lay it on a mark.
    ///
    /// # Errors
    ///
    /// Why the pick was handed to nobody, where it wasn't.
    pub(super) fn pass_on(
        &self,
        ask: u64,
        (steer, said): (&Steer, &Value),
        on: &Value,
        (checked, surface): (bool, Option<String>),
    ) -> Result<(), String> {
        let here = &self.here;
        let machine = on.as_str();
        let lives_on = machine.map_or_else(|| on.to_string(), str::to_owned);
        let what = passed_as(here, steer, &lives_on)?;
        let named = what.named();
        let told = machine.is_some_and(|on| self.told_living_on(&steer.address, on));
        let (address, on) = (cut(&steer.address), cut(&lives_on));
        if !told {
            return Err(format!(
                "{here} told {} of no session {address} living on {on}, so it passes no \
                 steer there and writes none here: make the {named} on that machine",
                self.other
            ));
        }
        let Some(node) = self.node.clone() else {
            return Err(format!(
                "{here} passes no steer on over this link, so this {named} for {address} is \
                 said to no session: answer on {on}"
            ));
        };
        let persons = steer::claims_the_person(said);
        let passed = SteerPassed {
            from: self.other.clone(),
            address: steer.address.clone(),
            steer: said.as_object().cloned().unwrap_or_default(),
            on: lives_on,
            checked,
            dialled: self.dialled.holds_to_a_key_named(),
            surface: surface.filter(|word| persons && Sprout::is_a_surface(word)),
        };
        let (answering, here) = (self.answering.clone(), here.clone());
        tokio::spawn(async move {
            let reply = passed_by(&node, passed, what, &here).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
        Ok(())
    }

    /// Whether this link has said, and not said ended since, a stub
    /// of a session that goes by `address` and lives on the machine
    /// `on`, as the stub says both.
    fn told_living_on(&self, address: &str, on: &str) -> bool {
        self.sent.values().any(|said| {
            let lives_on = said.body.get(stubs::RELAYED_FROM).and_then(Value::as_str);
            let addresses = said.body.get("addresses").and_then(Value::as_array);
            let mut goes_by = addresses.into_iter().flatten().filter_map(Value::as_str);
            lives_on == Some(on) && goes_by.any(|its| its.eq_ignore_ascii_case(address))
        })
    }
}
