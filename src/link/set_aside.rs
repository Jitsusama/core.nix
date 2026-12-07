//! What a link's log says of the messages a keep sets aside.
//!
//! A message held back from the other end, as no session there can
//! use it, is judged again each minute for an hour from when it was
//! sent, and then set aside: judged no more on that link, and left
//! out of what the link keeps for the next. Nothing said so, and a
//! link that stands for hours sets aside what a peer come there
//! since could use. So each keep that sets any aside says one line
//! of them: how many, when they were sent, the peers they name most,
//! and the newest by its id.
//!
//! One line a keep, never one a message: a worker's link holds back
//! nearly every message its machine keeps, some 25,000 a day on one
//! home's node on 7 December 2026, on each of 46 links.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::usable::Aim;
use crate::declared::quoted;
use crate::store::folders::sent_at;

/// How many peers one keep's line counts apart: a message names what
/// its writer likes, so past these a peer not yet counted is counted
/// with no name.
const PEERS_COUNTED: usize = 256;

/// How many peers a line names.
const PEERS_SAID: usize = 3;

/// How many characters of a peer's address a line shows.
const PEER_SHOWN: usize = 32;

/// `peer` as a line says it. An address is its message's writer's
/// word, so it is cut to [`PEER_SHOWN`] characters and all but
/// letters, digits, dash and underscore are shown as `?`: none can
/// pass for another entry of the line, or for its count.
fn shown(peer: &str) -> String {
    let plain = |said: char| said.is_ascii_alphanumeric() || said == '-' || said == '_';
    (peer.chars().take(PEER_SHOWN))
        .map(|said| if plain(said) { said } else { '?' })
        .collect()
}

/// What one keep set aside.
#[derive(Debug, Default)]
pub(super) struct SetAside {
    /// How many messages.
    count: usize,
    /// When the oldest was sent, in milliseconds, as its id says.
    oldest: Option<i64>,
    /// When the newest was sent, and which that was.
    newest: Option<(i64, String)>,
    /// How many of them name each peer, by its address.
    peers: BTreeMap<String, usize>,
    /// How many names went uncounted past [`PEERS_COUNTED`] peers.
    uncounted: usize,
}

impl SetAside {
    /// Counts the message `id` as set aside, with the peers `aim`
    /// says it is sent to, where the link kept that of it, each once
    /// however often the message names it.
    pub(super) fn add(&mut self, id: &str, aim: Option<&Aim>) {
        self.count += 1;
        if let Some(at) = sent_at(id) {
            self.oldest = Some(self.oldest.map_or(at, |oldest| oldest.min(at)));
            if self.newest.as_ref().is_none_or(|(newest, _)| at > *newest) {
                self.newest = Some((at, id.to_owned()));
            }
        }
        let named: BTreeSet<&str> = aim.into_iter().flat_map(Aim::peers).collect();
        for peer in named {
            if let Some(named) = self.peers.get_mut(peer) {
                *named += 1;
            } else if self.peers.len() < PEERS_COUNTED {
                self.peers.insert(peer.to_owned(), 1);
            } else {
                self.uncounted += 1;
            }
        }
    }

    /// What the log says of these at `now`, set aside from `other`
    /// once sent over `past` ago: nothing where none was.
    pub(super) fn said(&self, other: &str, past: Duration, now: i64) -> Option<String> {
        if self.count == 0 {
            return None;
        }
        let ago = |at: i64| now.saturating_sub(at) / 60_000;
        let sent = match (self.oldest, &self.newest) {
            (Some(oldest), Some((newest, id))) => format!(
                "sent from {} to {} min ago, the newest {}",
                ago(oldest),
                ago(*newest),
                quoted(id)
            ),
            _ => "none with an id that says when it was sent".to_owned(),
        };
        let mut most: Vec<(&String, &usize)> = self.peers.iter().collect();
        most.sort_by(|(a, named), (b, other)| other.cmp(named).then(a.cmp(b)));
        let peers = if most.is_empty() {
            "the link kept no peer they name".to_owned()
        } else {
            let named: Vec<String> = (most.iter().take(PEERS_SAID))
                .map(|(peer, named)| format!("{} ({named})", shown(peer)))
                .collect();
            let more = most.len().saturating_sub(PEERS_SAID);
            let rest = match (more, self.uncounted) {
                (0, 0) => String::new(),
                (more, 0) => format!(", and {more} more peers"),
                (more, uncounted) => {
                    format!(", and {more} more peers and {uncounted} names past those counted")
                }
            };
            format!("the peers they name most: {}{rest}", named.join(", "))
        };
        Some(format!(
            "set aside {} of the messages held back from {other}, each sent over {} min ago, \
             to be judged no more on this link: {sent}; {peers}",
            self.count,
            past.as_secs() / 60
        ))
    }
}
