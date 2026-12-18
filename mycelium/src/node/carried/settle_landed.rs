//! The scratch a carry left here taken, as the node of the machine
//! its session landed on asks.
//!
//! A settling lets a carry's trees go and its hypha's temporary
//! folder; the rest of the scratch the session left stays until its
//! hypha ends, since this machine is never told that what it sent
//! was laid where the session landed. The node there reads the
//! session's arrival file, and asks this one over their link
//! ([`crate::wire::Request::SettleLanded`]), handing that file.
//!
//! This node honours the ask by six things of its own, each read
//! here and none taken from the asker's word: the asker is proved
//! the end of this node's link with the machine it names; the
//! newest carry of the session this node keeps is one from this
//! machine; that carry's own line says the session left for the
//! machine that asks; the session isn't seen running here; this
//! node itself sees it running on the machine that asks; and no
//! other session of its hypha is seen running here, since the
//! scratch is the hypha's and one that is may stand in it. The
//! arrival handed is a claim the node judges nothing of: it is
//! written to `pi-carry settle --landed` with the machine that
//! asks, and that program holds it against the done file this
//! machine's own carry wrote before it takes anything. One thing
//! of it the node does read: where it names the archive it laid by
//! its sum, the carry's trees are settled first, inside their day,
//! and the scratch is taken only once an answer of that settling
//! is kept ([`crate::carry::settle::Settler::settles_first`]).
//!
//! The program runs as a session of this machine runs in no fence,
//! through the launcher the machine declares for one
//! ([`super::fixed_word`]), never as the node's account: where
//! sessions run as an account of their own the node's can't empty
//! what a session made, and a fenced run sees none of the machine's
//! processes, so it could not tell a folder one stands in. A
//! machine that declares no such launcher takes nothing, and its
//! answer says so.

use super::super::Shared;
use super::fixed_word::{Ended, Unrun, Word};
use crate::carry::kept;
use crate::carry::settle::Settler;
use crate::declared::Kind;
use crate::store::Store;
use crate::wire::{FromCounted, Reply, Response, SettleLanded};

/// What `pi-carry settle --landed` is fed: the machine that asks as
/// `on`, the `arrival` it handed and, where its node handed a count
/// within its bounds of what stands laid there, that count as
/// `counted`. The count lies beside the arrival and never in it:
/// the arrival is the session's word, and what lies beside it is
/// a node's, which is how the program tells them apart. One past
/// its bounds is left out, and nothing left out proves a thing
/// laid.
fn fed_to_settle(
    from: &str,
    arrival: serde_json::Map<String, serde_json::Value>,
    counted: Option<FromCounted>,
) -> Vec<u8> {
    let mut fed = serde_json::json!({"on": from, "arrival": arrival});
    if let Some(counted) = counted.filter(|counted| counted.past().is_none()) {
        fed["counted"] = serde_json::json!(counted);
    }
    fed.to_string().into_bytes()
}

/// The most of what `pi-carry settle --landed` writes that is kept:
/// a line for each entry right in a scratch, of which an answer
/// hands on 1024 at the most.
const SAID_MOST: usize = 1024 * 1024;

impl<S: Store> Shared<S> {
    /// Takes the scratch the carry of `asked`'s session left here,
    /// on the arrival the machine it landed on hands, and answers
    /// what became of each entry of it ([`Response::Settled`]), or
    /// says why nothing is taken.
    ///
    /// It answers only the end of this node's link with the machine
    /// that asks, as an ask to settle is answered
    /// ([`Self::settle_asked`]), and only an ask within its bounds
    /// ([`SettleLanded::said_within`]) whose arrival says it was
    /// laid `whole`. Each of those refusals is
    /// one fixed line that names nothing the asker chose, and the
    /// log says nothing of a refusal; it says each ask it honours,
    /// and never the arrival.
    pub(in crate::node) async fn settle_landed(&self, asked: SettleLanded) -> Reply {
        let here = &self.machine;
        let SettleLanded {
            session,
            arrival,
            from,
            from_counted,
        } = asked;
        let (_, claims) = self.judged().await.map_err(|why| {
            format!("who asks couldn't be judged, so no scratch is taken as asked: {why}")
        })?;
        if !self.relays_as_end_of(&from, &claims).await {
            return Err(format!(
                "{here} takes the scratch a carry left only as the end of its link with the \
                 machine that asks, and this asker isn't proved that end"
            ));
        }
        if !SettleLanded::said_within(&session, &arrival) {
            return Err(format!(
                "{here} takes no ask to take a scratch that names no session or one past {} \
                 bytes, or hands an arrival past {} bytes",
                crate::wire::SettleAsked::SESSION_MOST,
                SettleLanded::ARRIVAL_MOST
            ));
        }
        if arrival.get("whole") != Some(&serde_json::Value::Bool(true)) {
            return Err(format!(
                "{here} takes no scratch on an arrival that doesn't say it was laid whole; it \
                 is asked again once that session's arrival file says so"
            ));
        }
        let Some(settler) = self.settles.clone() else {
            return Err(format!(
                "{here}'s node settles no carries, so it takes no scratch as asked"
            ));
        };
        let carry = self.newest_from_here(&session).await?;
        self.scratch_free_for(&carry, &session, &from)?;
        said!(
            "{}'s node asks that the scratch {}'s carry left here be taken: its session \
             landed there",
            from.escape_debug(),
            carry.said("address").escape_debug(),
        );
        // A landing that hands a sum has its carry's trees settled first.
        let handed = serde_json::Value::Object(arrival.clone());
        let (first, held) = (settler.clone(), carry.clone());
        let settled = tokio::task::spawn_blocking(move || first.settles_first(&held, &handed));
        settled
            .await
            .map_err(|error| Settler::first_stopped(here, &error))??;
        let held = carry.clone();
        let taking = tokio::task::spawn_blocking(move || settler.takes(&held));
        let (taking, words) = match taking.await {
            Ok(taking) => taking?,
            Err(error) => {
                return Err(format!(
                    "{here}'s look at that carry stopped ({error}), so nothing of its scratch \
                     was taken; it is asked again"
                ));
            }
        };
        let word = Word {
            words,
            fence: Kind::None,
            quest: carry.said("quest"),
            from: None,
            named: ("settle", &session),
            stdin: Some(fed_to_settle(&from, arrival, from_counted)),
            keeps: SAID_MOST,
        };
        let ended = match self.runs_fixed(word).await {
            Ok(Ended { code, out }) => Ok((code, out)),
            Err(Unrun::NoFence(why) | Unrun::NoScratch(why) | Unrun::Unstarted(why)) => Err(why),
        };
        // What it says of the session's record is kept under a lock.
        let taken = tokio::task::spawn_blocking(move || taking.answered(ended));
        let taken = taken.await.map_err(|error| {
            format!(
                "{here}'s read of what its pi-carry said of that scratch stopped ({error}), so \
                 nothing is known taken; it is asked again"
            )
        })?;
        if let Some(left_out) = taken.left_out(carry.said("address")) {
            said!("{left_out}");
        }
        taken.answer.map(Response::Settled)
    }

    /// Whether `carry`, this node's own record of `session`'s
    /// carry from here, and where this node sees sessions now let
    /// the scratch it left be taken as `from` asks.
    ///
    /// # Errors
    ///
    /// In words for the asker: where the carry's own line says the
    /// session left for another machine, the session is seen
    /// running here or isn't seen running on `from`, or another
    /// session that says it extends the carry's hypha is seen
    /// running or parked here.
    fn scratch_free_for(
        &self,
        carry: &kept::Kept,
        session: &str,
        from: &str,
    ) -> Result<(), String> {
        let here = &self.machine;
        if carry.said("to") != from {
            return Err(format!(
                "{here}'s own record says that session left for another machine than {from}, \
                 so it takes none of its scratch as {from} asks"
            ));
        }
        match self.runs_on().get(session) {
            Some(on) if on == here => {
                return Err(format!(
                    "{here} sees that session running on {here}, so the scratch its carry \
                     left there is in use and stays"
                ));
            }
            Some(on) if on == from => {}
            _ => {
                return Err(format!(
                    "{here} doesn't see that session running on {from} now, so it takes none \
                     of its scratch as {from} asks; it is asked again"
                ));
            }
        }
        let hypha = carry.said("quest");
        let sessions = self.lock().state.shared_sessions();
        let of_hypha = |one: &std::sync::Arc<crate::record::Session>| {
            one.id != session
                && one.machine == *here
                && one.quest.as_deref() == Some(hypha)
                && super::super::stands(one)
        };
        if sessions.iter().any(of_hypha) {
            return Err(format!(
                "{here} sees another session of the same hypha running on {here}, so the \
                 scratch that carry left there is in use and stays; it is asked again"
            ));
        }
        Ok(())
    }
}
