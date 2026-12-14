//! What the person bids of a post in their name on a change, as the
//! node keeps it and as a surface asks it at the node's socket.
//!
//! A bidding is the person's proved say, so one is kept only of an ask
//! whose surface the node proves ([`super::asker::surface`]); any other
//! is refused and nothing is kept. The node names its person and stamps
//! the instant itself, so no asker says either.

mod kept;

pub(super) use kept::{Biddings, KIND, MOST};

use super::asker::surface::Read;
use super::{Shared, asker};
use crate::record::bidding::Bidding;
use crate::store::Store;
use crate::wire::{Bid, Reply, Response, Sprout};

/// How every refusal of a bid opens.
const NONE_KEPT: &str = "no bidding is kept";

/// The word a node names its person by: its realm has the one.
const PERSON: &str = "person";

impl<S: Store> Shared<S> {
    /// Keeps what the person bids on a change as `asked` says it, and
    /// answers the bidding as kept. Refused, nothing kept, where the
    /// person's own login doesn't ask it, where the surface it names
    /// isn't proved to ask it, and where a field isn't as a bidding
    /// holds it.
    pub(super) async fn bid_asked(&self, asked: Bid) -> Reply {
        let (by, _) = self.judged().await?;
        let peer = (self.client, self.client_started);
        let (processes, declared_at) = (self.processes.clone(), self.declared.clone());
        let said = asked.surface.clone();
        // What's declared is read off the node's serving thread, as a
        // sprout's is, so a read that hangs holds up only this bid.
        let read = tokio::task::spawn_blocking(move || {
            asker::persons_own(peer.0, &processes, "bid on a change")?;
            let known = crate::declared::known(&declared_at);
            Ok::<_, String>(asker::surface::read(
                Some(said),
                by,
                peer,
                &processes,
                &known,
            ))
        })
        .await
        .map_err(|error| format!("who asks couldn't be told: {error}"))??;
        let surface = match read {
            Some(Read::Proved { surface, .. }) => surface,
            Some(Read::Dropped { surface, why }) => {
                return Err(format!(
                    "{NONE_KEPT}: the surface {surface} isn't proved: {why}; a bidding is kept \
                     only of a press at a surface this node proves"
                ));
            }
            Some(Read::Misnamed) | None => {
                return Err(format!(
                    "{NONE_KEPT}: a bid names the surface that asks it in one word of lowercase \
                     letters, {} at most",
                    Sprout::SURFACE_LONGEST
                ));
            }
        };
        let now = jiff::Timestamp::now();
        let bid = bidding(&asked, &surface, now)?;
        let kept = self.biddings.bid_here(bid, now);
        kept.map(Response::Bidding)
            .ok_or_else(|| format!("{NONE_KEPT}: {MOST} stand, each bid later than this one"))
    }
}

/// The bidding `asked` makes at `surface`, proved, and `now`, read as
/// the type reads any, so nothing past a bound is kept; or the
/// refusal, naming the field and what is wrong with it.
fn bidding(asked: &Bid, surface: &str, now: jiff::Timestamp) -> Result<Bidding, String> {
    spelled(&asked.change)?;
    let said = serde_json::json!({
        "change": asked.change,
        "person": PERSON,
        "mode": asked.mode,
        "by": asked.by,
        "surface": surface,
        "at": now,
    });
    serde_json::from_value(said).map_err(|error| format!("{NONE_KEPT}: {error}"))
}

/// That `change` is an address a surface and a reader spell alike: no
/// letter of it unseen, and no blank at either end. Nothing is folded
/// or cut, since the key is the address whole and as given.
fn spelled(change: &str) -> Result<(), String> {
    if change.chars().any(crate::declared::escaped) {
        return Err(format!(
            "{NONE_KEPT}: `change` holds a letter that doesn't show"
        ));
    }
    if change.trim() != change {
        return Err(format!("{NONE_KEPT}: `change` begins or ends with a blank"));
    }
    Ok(())
}
