//! What an end that runs apart from its node says as that node goes
//! and as it answers again.
//!
//! A link another machine dialled runs on while its machine's node
//! restarts. The presences that node's own process kept go with the
//! process. Said ended, each such session has that word held 20 s
//! by the machine that made the worker and then carried out, while
//! the session, which tries its node's socket 1, 3, 7, 15, 31 and
//! 61 s after it went, says its presence again only once that is
//! done: it goes and comes back for every machine told.
//!
//! So the end says no end at once of a session whose presence said
//! its node kept it. It waits [`GOES_WITHIN`] for its asking of the
//! node to find the node gone, and names the session then in an
//! `Away`, which holds it out of reach at the far end and ends
//! nothing; as its node answers again it says `Back`, from which
//! the far end gives each session named a minute to say its
//! presence. Where the node stands through the wait, the session
//! ended by itself, and its end is said that much late. A session
//! named says its presence to the node that came back, and goes
//! whole as a new one does, this end having let go of all it sent
//! of it. An end whose node is gone as its link opens says so ahead
//! of its Have and names none, knowing none: the far end holds
//! what that Have leaves out
//! ([`End::held_while_gone`](crate::link::End::held_while_gone)).
//!
//! Only a far end whose hello says `away` is told so; any other is
//! said each end as it comes, as is every far end by an end its
//! node keeps in its own process, which goes with its node.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::time::Duration;

use serde_json::Value;
use tokio::io::AsyncWrite;
use tokio::time::Instant;

use crate::link::carried::Node;
use crate::link::tally::Counted;
use crate::link::{End, Frame, Housed, now, send};
use crate::store::{Presence, Reading, Store};

/// How long the end of a session its node kept waits unsaid for
/// word that the node went. The end's asking of its node ends as
/// the node hangs up, so word of a going comes within a look of
/// the presences going: in the one stop measured, the end's word
/// that a session ended came 90 ms after the stop. Five looks are
/// that with room, and are what a session that truly ended reads
/// as living for the longer at the far end, beside the 20 s its
/// end is held there. Where the node refused this end's asking,
/// the end asks again only each 1 s to 30 s and may learn of a
/// going past this wait: those ends are said, as all were.
pub(in crate::link) const GOES_WITHIN: Duration = Duration::from_secs(5);

/// What a presence says where its machine's node presents its
/// session itself, as the node's own process's (`BY_NODE` in
/// `src/node/worker/mod.rs`, which writes it).
const BY_NODE: &str = "byNode";

/// What an end that runs apart from its node keeps of that node's
/// sessions, for its going.
#[derive(Default)]
pub(in crate::link) struct Going {
    /// The sessions living here, as last read, whose presence says
    /// its node kept it.
    kept: BTreeSet<String>,
    /// Those of them that live no more and whose end is unsaid,
    /// each with when it was read so and how often the node had
    /// answered this end's asking by then.
    waiting: BTreeMap<String, (Instant, u64)>,
    /// Whether the far end was told the node went, and not since
    /// that it answers again.
    said_away: bool,
}

/// The sessions of this machine living in `reading`, and those of
/// them whose presence says its node kept it.
fn living_here(reading: &Reading) -> (BTreeSet<&str>, BTreeSet<String>) {
    let mut living = BTreeSet::new();
    let mut kept = BTreeSet::new();
    for presence in &reading.presences {
        if presence.elsewhere.is_some() || !presence.lives {
            continue;
        }
        living.insert(presence.session.as_str());
        if presence.body.get(BY_NODE) == Some(&Value::Bool(true)) {
            kept.insert(presence.session.clone());
        }
    }
    (living, kept)
}

/// Whether `after` says its node keeps its session as `before`
/// did. Which sessions the node keeps is read where every presence
/// is ([`End::say_ended`]), so a word that moves it is no word of
/// one session alone.
pub(in crate::link) fn kept_alike(before: &Presence, after: &Presence) -> bool {
    before.body.get(BY_NODE) == after.body.get(BY_NODE)
}

impl<S: Store> End<S> {
    /// What this end's asking of its node last knew of it, where
    /// the end is one that says its node's going: it runs apart
    /// from the node, asks it, and the far end's hello says it
    /// reads the word.
    pub(in crate::link) fn says_going(&self) -> Option<Node> {
        let apart = self.housed == Housed::ApartFromItsNode && self.said.away;
        self.away.node().filter(|_| apart)
    }

    /// Whether this end owes the far end no word of its node's
    /// going, so that a pass which reads only the sessions that
    /// moved leaves all it says of that going as it stood: it
    /// says none ([`Self::says_going`]), or its node stands, no
    /// `Away` it said waits on a `Back`, and no session's end
    /// waits unsaid.
    pub(in crate::link) fn owes_no_going(&self) -> bool {
        let (said, waits) = (self.going.said_away, !self.going.waiting.is_empty());
        self.says_going()
            .is_none_or(|node| node.away.is_none() && !said && !waits)
    }

    /// Lets go of what this end sent of each of `ended`, which
    /// lives here no more or is told the far end no more, and says
    /// its end; but of one its node kept that lives no more in
    /// `reading`, where this end says its node's going
    /// ([`Self::says_going`]), the end waits unsaid for word of
    /// that going ([`Self::say_going`]).
    pub(in crate::link) async fn say_ended(
        &mut self,
        ended: Vec<String>,
        reading: &Reading,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let node = self.says_going();
        let (living, kept) = match node {
            Some(_) => living_here(reading),
            None => (BTreeSet::new(), BTreeSet::new()),
        };
        for session in ended {
            if self.sent.remove(&session).is_some() {
                self.chosen.forget();
            }
            self.pacing.ended(&session);
            self.cuts.ended(&session);
            self.light.remove(&session);
            match node {
                Some(node)
                    if self.going.kept.contains(&session) && !living.contains(session.as_str()) =>
                {
                    let read = (Instant::now(), node.answered);
                    self.going.waiting.entry(session).or_insert(read);
                }
                _ => send(writing, &Frame::Ended { session }).await?,
            }
        }
        if node.is_some() {
            // One that lives again says so by its presence, and
            // nothing waits to be said of it.
            (self.going.waiting).retain(|session, _| !living.contains(session.as_str()));
            self.going.kept = kept;
        }
        Ok(())
    }

    /// Says, at a look, what is due of this end's node going: an
    /// `Away` naming each session whose end waits unsaid where the
    /// node is gone, or answered anew since the session was read
    /// as living no more, and one naming none where the node is
    /// found gone with no such session, since the far end may
    /// hold an end for a presence no node is there to take; a
    /// `Back` once the node answers after an `Away`; and the end
    /// of each session that waited [`GOES_WITHIN`] with the node
    /// standing all the while.
    pub(in crate::link) async fn say_going(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let Some(node) = self.says_going() else {
            return Ok(());
        };
        let went = |answered: u64| node.away.is_some() || node.answered != answered;
        let (gone, waits): (BTreeMap<_, _>, BTreeMap<_, _>) =
            (std::mem::take(&mut self.going.waiting).into_iter())
                .partition(|(_, (_, answered))| went(*answered));
        self.going.waiting = waits;
        if !gone.is_empty() || (node.away.is_some() && !self.going.said_away) {
            // Since the node was found gone, or, of one that came
            // back between two looks, since its sessions were read
            // as living no more.
            let since = (node.away)
                .or_else(|| gone.values().map(|(read, _)| *read).min())
                .map_or(Duration::ZERO, |since| since.elapsed());
            let since = now().saturating_sub(i64::try_from(since.as_millis()).unwrap_or(i64::MAX));
            let sessions = gone.into_keys().collect();
            send(writing, &Frame::Away { since, sessions }).await?;
            self.going.said_away = true;
        }
        if self.going.said_away && node.away.is_none() {
            send(writing, &Frame::Back { at: now() }).await?;
            self.going.said_away = false;
        }
        let waited = |read: &Instant| read.elapsed() >= GOES_WITHIN;
        let ended: Vec<String> = (self.going.waiting.iter())
            .filter(|(_, (read, _))| waited(read))
            .map(|(session, _)| session.clone())
            .collect();
        for session in ended {
            self.going.waiting.remove(&session);
            send(writing, &Frame::Ended { session }).await?;
        }
        Ok(())
    }

    /// Says, ahead of this end's Have, that its node is gone where
    /// it is as the link opens, naming none: an end begun with its
    /// node gone knows none of that node's sessions, and the far
    /// end holds what the Have leaves out.
    pub(in crate::link) async fn say_gone_first(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let Some(since) = self.says_going().and_then(|node| node.away) else {
            return Ok(());
        };
        let since = i64::try_from(since.elapsed().as_millis()).unwrap_or(i64::MAX);
        let (since, sessions) = (now().saturating_sub(since), Vec::new());
        send(writing, &Frame::Away { since, sessions }).await?;
        self.going.said_away = true;
        Ok(())
    }
}
