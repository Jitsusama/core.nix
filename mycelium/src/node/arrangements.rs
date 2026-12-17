//! What the person arranges with an author for a repository of a
//! host, as the node keeps it and as a surface asks it at the node's
//! socket.
//!
//! An arrangement is the person's proved say, so one is kept only of
//! an ask whose surface the node proves ([`super::asker::surface`]);
//! any other is refused and nothing is kept. The node names its person
//! and stamps the instant itself, so no asker says either.
//!
//! One arranged at another of the person's machines is kept as a
//! link's end hands it over ([`heard`]), as a bidding is, with the
//! person and the instant that machine's node wrote, and is told to
//! no machine; and each arranged here is handed to the node's links
//! to tell the machines they reach ([`beside`]).
//!
//! One more thing makes an arrangement here: the list the machine's
//! own configuration lays for the node, root's file, read as the
//! node starts ([`declared`]). It is the person's say as their list
//! of authors is, laid with no press, so no ask at the socket may
//! say it was declared, and one a link brought says so only from the
//! machine that made this one.
//!
//! The realm's bearing, the person's standing words to every session
//! of the realm, is kept beside them ([`bearing`]) and told over the
//! same links, since it goes where they go: laid at the node no
//! machine made and taken by each machine from the one that made it
//! ([`bearing_asked`]).

mod bearing;
mod bearing_asked;
mod declared;
mod heard;
mod kept;

pub(super) use kept::{Arrangements, KIND, LIVE};

use std::path::Path;
use std::sync::Arc;

use super::Shared;
use super::bidding::Asks;
use crate::link::starts as link;
use crate::record::arrangement::Arrangement;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::{Arrange, Reply, Response};

/// How every refusal of an arrangement opens.
const NONE_KEPT: &str = "no arrangement is kept";

/// The word a node names its person by: its realm has the one.
const PERSON: &str = "person";

/// How an arrangement's refusals name it.
const ARRANGE: Asks = Asks {
    none_kept: NONE_KEPT,
    does: "arrange a post in their name",
    one: "an arrangement",
    ask: "an arrangement",
};

/// The arrangements `realm`'s node keeps, in its own file beside
/// `carries`, with every one made here that it keeps handed to
/// `links`, the links the node keeps in its own process, as it starts
/// and each time those change: so each link tells the other end what
/// the person arranged here, and nothing another machine told. What
/// root's list for the realm declares is kept first, as made here,
/// but on a machine another `made`: there every session may be root,
/// so its list is read by nothing, and what its maker's list
/// declares reaches it over their link.
pub(super) fn beside(
    carries: &Path,
    realm: &str,
    links: &link::Asks,
    shares: Option<&Places>,
) -> Arc<Arrangements> {
    // A record of its maker that can't be read, or names no machine,
    // is read as one: no list is taken on a doubt.
    let made =
        shares.is_some_and(|shares| !matches!(shares.maker(), Ok(None)) || shares.maker_unfit());
    let links = links.clone();
    let now = jiff::Timestamp::now();
    let list = declared::file_of(realm);
    let listed = if made {
        declared::unread(&list);
        Vec::new()
    } else {
        declared::read(&list, &[declared::ROOT], now)
    };
    let kept = Arrangements::beside(carries, realm).declaring(listed, now);
    Arc::new(kept.telling(move |made| links.arrangements_told(made)))
}

impl<S: Store> Shared<S> {
    /// Keeps what the person arranges with an author as `asked` says
    /// it, and answers the arrangement as kept. Refused, nothing kept,
    /// where the person's own login doesn't ask it, where the surface
    /// it names isn't proved to ask it, where a field isn't as an
    /// arrangement holds it, `by` says root's list declared it or it
    /// covers every repository, as only that list does, and where the
    /// node's file can't take it.
    pub(super) async fn arrange_asked(&self, asked: Arrange) -> Reply {
        if asked.by == declared::BY {
            return Err(format!(
                "{} keeps no arrangement: `by` says `{}`, which only root's list on a \
                 machine makes; say what the person did, as `press`",
                self.machine,
                declared::BY
            ));
        }
        if asked.repository == declared::EVERY {
            return Err(format!(
                "{} keeps no arrangement: `repository` says `{}`, every repository, which \
                 only root's list on a machine arranges; name the one repository",
                self.machine,
                declared::EVERY
            ));
        }
        let surface = self.surface_proved(asked.surface.clone(), &ARRANGE).await?;
        let now = jiff::Timestamp::now();
        let made = arrangement(&asked, &surface, now)?;
        let kept = self.arrangements.arranged_here(made, now);
        kept.map(|kept| Response::Arrangement(Box::new(kept)))
            .map_err(|why| format!("{NONE_KEPT}: {why}"))
    }
}

/// The arrangement `asked` makes at `surface`, proved, and `now`, read
/// as the type reads any, so nothing past a bound is kept; or the
/// refusal, naming the field or the path and what is wrong with it.
fn arrangement(
    asked: &Arrange,
    surface: &str,
    now: jiff::Timestamp,
) -> Result<Arrangement, String> {
    let said = serde_json::json!({
        "person": PERSON,
        "host": asked.host,
        "author": asked.author,
        "repository": asked.repository,
        "paths": asked.paths,
        "mode": asked.mode,
        "state": asked.state,
        "by": asked.by,
        "surface": surface,
        "at": now,
    });
    serde_json::from_value(said).map_err(|error| format!("{NONE_KEPT}: {error}"))
}
