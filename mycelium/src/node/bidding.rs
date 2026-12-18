//! What the person bids of a post in their name on a change, as the
//! node keeps it and as a surface asks it at the node's socket.
//!
//! A bidding is the person's proved say, so one is kept only of an ask
//! whose surface the node proves ([`super::asker::surface`]); any other
//! is refused and nothing is kept. The node names its person and stamps
//! the instant itself, so no asker says either.
//!
//! One bid at another of the person's machines is kept as a link's end
//! hands it over ([`heard`]), in this node's own process or as the end
//! of its link with the machine that made it, with the person and the
//! instant that
//! machine's node wrote, and is told to no machine; and each bid here
//! is handed to the node's links to tell the machines they reach
//! ([`kept_beside`]).

mod heard;
mod kept;

pub(super) use kept::{Biddings, KIND};

use std::path::Path;
use std::sync::Arc;

use super::asker::surface::Read;
use super::{Shared, asker};
use crate::link::starts as link;
use crate::record::bidding::Bidding;
use crate::store::Store;
use crate::wire::{Bid, Reply, Request, Response, Sprout};

/// How every refusal of a bid opens.
const NONE_KEPT: &str = "no bidding is kept";

/// What answers a bid, an arranging, a bearing laid and a fence
/// to lower, which the node's plain answers never reach.
const ANSWERED_BY: &str = "answered by `of_a_surface`";

/// What the node's plain answers say of one: [`ANSWERED_BY`].
pub(super) fn elsewhere() -> Reply {
    Err(ANSWERED_BY.to_owned())
}

/// Whether `asked` is one [`Shared::of_a_surface`] answers.
pub(super) const fn is_a_surfaces(asked: &Request) -> bool {
    use Request::{Arrange, Bid, LayBearing, LowerFence};
    matches!(asked, Bid(_) | Arrange(_) | LayBearing(_) | LowerFence(_))
}

/// What answers a bidding and an arrangement a link heard, which
/// they never reach either.
pub(super) const HEARD_ANSWERED_BY: &str = "answered by `of_a_link`";

/// The word a node names its person by: its realm has the one.
const PERSON: &str = "person";

/// How the refusals of an ask the person alone makes at a surface name
/// it: a bid here, and whatever else is kept as their proved say.
pub(super) struct Asks {
    /// How every refusal of it opens, as `no bidding is kept`.
    pub none_kept: &'static str,
    /// What its asker would do, as `bid on a change`.
    pub does: &'static str,
    /// What is kept of it, as `a bidding`.
    pub one: &'static str,
    /// What names the surface that asks, as `a bid`.
    pub ask: &'static str,
}

/// How a bid's refusals name it.
const BID: Asks = Asks {
    none_kept: NONE_KEPT,
    does: "bid on a change",
    one: "a bidding",
    ask: "a bid",
};

/// The biddings `realm`'s node keeps, in its own file beside
/// `carries`, with every one bid here that stands handed to `links`,
/// the links the node keeps in its own process, as it starts and each
/// time those change: so each link tells the other end what the
/// person bid here, and nothing another machine told.
pub(super) fn kept_beside(carries: &Path, realm: &str, links: &link::Asks) -> Arc<Biddings> {
    let (links, now) = (links.clone(), jiff::Timestamp::now());
    let kept = Biddings::beside(carries, realm);
    Arc::new(kept.telling(now, move |standing| links.biddings_told(standing)))
}

impl<S: Store> Shared<S> {
    /// Answers what the person asks at a surface of a post in their
    /// name: a bid ([`Self::bid_asked`]) or an arranging
    /// ([`Self::arrange_asked`]); and what is laid as the realm's
    /// bearing ([`Self::lay_bearing_asked`]), which is kept beside
    /// what they arrange and asks no surface; and a session's fence
    /// to lower ([`Self::lower_fence_asked`]), which asks none
    /// either and is judged, as a bearing laid is, by who asks.
    pub(super) async fn of_a_surface(&self, asked: Request) -> Reply {
        match asked {
            Request::Bid(bid) => self.bid_asked(bid).await,
            Request::Arrange(arranged) => self.arrange_asked(arranged).await,
            Request::LayBearing(laid) => self.lay_bearing_asked(laid).await,
            Request::LowerFence(lower) => self.lower_fence_asked(lower).await,
            _ => Err("only a bid, an arranging, a bearing and a fence are answered so".to_owned()),
        }
    }

    /// Keeps what the person bids on a change as `asked` says it, and
    /// answers the bidding as kept. Refused, nothing kept, where the
    /// person's own login doesn't ask it, where the surface it names
    /// isn't proved to ask it, where a field isn't as a bidding holds
    /// it, and where the node's file can't take it.
    pub(super) async fn bid_asked(&self, asked: Bid) -> Reply {
        let surface = self.surface_proved(asked.surface.clone(), &BID).await?;
        let now = jiff::Timestamp::now();
        let bid = bidding(&asked, &surface, now)?;
        let kept = self.biddings.bid_here(bid, now);
        kept.map(|kept| Response::Bidding(Box::new(kept)))
            .map_err(|why| format!("{NONE_KEPT}: {why}"))
    }

    /// The surface `said` names, where the person's own login asks
    /// and the node proves that surface asks it; or the refusal, in
    /// the words `asks` names the ask by. The word `portal`, which
    /// a sprout and a steer keep of the program declared for the
    /// person's keys, is kept here of no asker but a surface's
    /// own: what is asked here goes out in the person's name, and
    /// that program is proved by less than a surface's is.
    pub(super) async fn surface_proved(
        &self,
        said: String,
        asks: &'static Asks,
    ) -> Result<String, String> {
        let (by, _) = self.judged().await?;
        let peer = (self.client, self.client_started);
        let (processes, declared_at) = (self.processes.clone(), self.declared.clone());
        // What's declared is read off the node's serving thread, as a
        // sprout's is, so a read that hangs holds up only this ask.
        let read = tokio::task::spawn_blocking(move || {
            asker::persons_own(peer.0, &processes, asks.does)?;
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
        match read {
            Some(Read::Proved { surface, .. }) => Ok(surface),
            Some(Read::Dropped { surface, why, .. }) => Err(unproved(asks, &surface, &why)),
            Some(Read::Portals { but }) => Err(unproved(asks, Sprout::PORTAL, &but)),
            Some(Read::Misnamed) | None => Err(format!(
                "{}: {} names the surface that asks it in one word of lowercase letters, {} at \
                 most",
                asks.none_kept,
                asks.ask,
                Sprout::SURFACE_LONGEST
            )),
        }
    }
}

/// The refusal of an ask whose `surface` isn't proved, and `why`, in
/// the words `asks` names the ask by.
fn unproved(asks: &Asks, surface: &str, why: &str) -> String {
    format!(
        "{}: the surface {surface} isn't proved: {why}; {} is kept only of a press at a \
         surface this node proves",
        asks.none_kept, asks.one
    )
}

/// The bidding `asked` makes at `surface`, proved, and `now`, read as
/// the type reads any, so nothing past a bound is kept and no word a
/// reader couldn't spell again, and the showing it names, where it
/// names one, is kept only in a showing's shape; or the refusal,
/// naming the field and what is wrong with it.
fn bidding(asked: &Bid, surface: &str, now: jiff::Timestamp) -> Result<Bidding, String> {
    let mut said = serde_json::json!({
        "change": asked.change,
        "person": PERSON,
        "mode": asked.mode,
        "by": asked.by,
        "surface": surface,
        "at": now,
    });
    if let Some(showing) = &asked.showing {
        said["showing"] = showing.as_str().into();
    }
    serde_json::from_value(said).map_err(|error| format!("{NONE_KEPT}: {error}"))
}
