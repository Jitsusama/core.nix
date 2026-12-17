//! What a link's log says of the messages its keeps set aside.
//!
//! A message held back from the other end, as no session there can
//! use it, is judged again each minute for an hour from when it was
//! sent, and then set aside: left out of each minute's judging and
//! of what the link keeps for the next, until the link has cause to
//! judge all it held again. Nothing said so, and a link that stands
//! for hours sets aside what a peer come there since could use. So
//! what keeps set aside is said in one line: how many, when they
//! were sent, the peers they name most, and the newest by its id.
//!
//! One line of all set aside since the last, never one a message or
//! one a keep: a worker's link holds back nearly every message its
//! machine keeps, some 25,000 a day on one home's node on 7 December
//! 2026, on each of 46 links, so nearly every minute's keep there
//! sets some aside, and a line a minute a link told of nothing
//! wrong. The first keep of a link to set any aside says so, a keep
//! says them again once [`SAID_EVERY`] has passed since the last
//! line, and the link's end says what is left, however it ends: one
//! that leaves and one dropped where it stood both do. A keep's line
//! is said with those of the other links of its node, one in a
//! minute ([`super::said_together`]).

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use tokio::time::Instant;

use super::usable::Aim;
use crate::declared::quoted;
use crate::store::folders::sent_at;

/// How long after a link's log said what its keeps set aside a keep
/// says so again. The line of the sessions a link leaves its other
/// end untold of ([`super::left_out`]) keeps this pace too.
pub(super) const SAID_EVERY: Duration = Duration::from_secs(600);

/// How many peers one line counts apart: a message names what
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

/// What a link's keeps set aside since its log last said so.
#[derive(Debug, Default)]
pub(super) struct Gathered {
    /// Those set aside since the last line.
    aside: SetAside,
    /// When the last line was said, by the link's clock.
    said: Option<Instant>,
    /// Whether any line was said, at a keep or as the link ends.
    any: bool,
}

impl Gathered {
    /// Counts the message `id` as set aside, with the peers `aim`
    /// says it is sent to ([`SetAside::add`]).
    pub(super) fn add(&mut self, id: &str, aim: Option<&Aim>) {
        self.aside.add(id, aim);
    }

    /// How many are gathered, set aside since the last line.
    pub(super) const fn count(&self) -> usize {
        self.aside.count
    }

    /// What the log says at `at`, at a keep, of those gathered, set
    /// aside from `other` once sent over `past` before `now`, and
    /// then none is gathered: nothing where none was, or where a line
    /// was said within [`SAID_EVERY`].
    pub(super) fn owed(
        &mut self,
        other: &str,
        past: Duration,
        now: i64,
        at: Instant,
    ) -> Option<String> {
        let lately = |said: Instant| at.saturating_duration_since(said) < SAID_EVERY;
        if self.said.is_some_and(lately) {
            return None;
        }
        let line = self.left(other, past, now)?;
        self.said = Some(at);
        Some(line)
    }

    /// What the log says of those gathered as the link ends, however
    /// lately a line was said, and then none is gathered: nothing
    /// where none was. It reads no clock of the link's, so a link
    /// dropped off its runtime says it too.
    pub(super) fn left(&mut self, other: &str, past: Duration, now: i64) -> Option<String> {
        let line = self.aside.said(other, past, now, !self.any)?;
        self.aside = SetAside::default();
        self.any = true;
        Some(line)
    }
}

/// What keeps set aside, for one line.
#[derive(Debug, Default)]
struct SetAside {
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
    fn add(&mut self, id: &str, aim: Option<&Aim>) {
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
    /// once sent over `past` ago: nothing where none was. The link's
    /// `first` such line counts from no line before it, and says so
    /// by leaving that out.
    fn said(&self, other: &str, past: Duration, now: i64, first: bool) -> Option<String> {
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
        let since = if first {
            ""
        } else {
            " since this was last said"
        };
        Some(format!(
            "set aside {} of the messages held back from {other}{since}, \
             each sent over {} min ago: {sent}; {peers}",
            self.count,
            past.as_secs() / 60
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::time::Instant;

    use super::{Gathered, SAID_EVERY};

    /// A clock a keep reads, in milliseconds: 8 December 2026.
    const NOW: i64 = 1_796_700_000_000;

    /// How long after its sending a message is set aside here.
    const PAST: Duration = Duration::from_secs(3600);

    /// The id of a message sent 61 minutes before [`NOW`], the `nth`.
    fn sent(nth: usize) -> String {
        format!("{}-2AF2DH-1-{nth}", NOW - 61 * 60_000)
    }

    // No line is said before a link's first, so its first line of what
    // its keeps set aside counts from none.
    #[test]
    fn a_links_first_line_of_what_was_set_aside_names_no_line_before_it() {
        let at = Instant::now();
        let mut gathered = Gathered::default();
        gathered.add(&sent(0), None);
        let first = gathered.owed("kestrel", PAST, NOW, at).unwrap_or_default();
        assert!(
            first.starts_with("set aside 1 of the messages held back from kestrel, each sent"),
            "the first line counts from no line before it: {first:?}"
        );

        gathered.add(&sent(1), None);
        gathered.add(&sent(2), None);
        let second = (gathered.owed("kestrel", PAST, NOW, at + SAID_EVERY)).unwrap_or_default();
        assert!(
            second.starts_with(
                "set aside 2 of the messages held back from kestrel since this was last said, \
                 each sent"
            ),
            "a line after the first counts from it: {second:?}"
        );

        gathered.add(&sent(3), None);
        let last = gathered.left("kestrel", PAST, NOW).unwrap_or_default();
        assert!(
            last.starts_with(
                "set aside 1 of the messages held back from kestrel since this was last said, \
                 each sent"
            ),
            "the link's end counts from the line before it: {last:?}"
        );
    }

    // A keep with none gathered says nothing: the first line a
    // later keep says has no line before it all the same.
    #[test]
    fn a_first_line_said_after_keeps_that_set_none_aside_names_no_line_before_it() {
        let at = Instant::now();
        let mut gathered = Gathered::default();
        assert_eq!(
            gathered.owed("kestrel", PAST, NOW, at),
            None,
            "none set aside, none said"
        );
        gathered.add(&sent(0), None);
        let minute = Duration::from_secs(60);
        let first = (gathered.owed("kestrel", PAST, NOW, at + minute)).unwrap_or_default();
        assert!(
            first.starts_with("set aside 1 of the messages held back from kestrel, each sent"),
            "a keep that said nothing is no line before the first: {first:?}"
        );
    }

    // A link that ends having said no such line says what it set
    // aside as its first.
    #[test]
    fn a_link_that_ends_with_no_line_said_names_none_before_its_last() {
        let mut gathered = Gathered::default();
        gathered.add(&sent(0), None);
        let last = gathered.left("kestrel", PAST, NOW).unwrap_or_default();
        assert!(
            last.starts_with("set aside 1 of the messages held back from kestrel, each sent"),
            "no line was said before the link's end: {last:?}"
        );

        // Nothing sets more aside once a link has said what is left;
        // were a line said after that one, it would count from it.
        gathered.add(&sent(1), None);
        let after = gathered.left("kestrel", PAST, NOW).unwrap_or_default();
        assert!(
            after.starts_with(
                "set aside 1 of the messages held back from kestrel since this was last said, \
                 each sent"
            ),
            "a line after the end's counts from it: {after:?}"
        );
    }
}
